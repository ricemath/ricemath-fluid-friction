      *> Generated from capi/include/ricemath_fluid_friction.h (value functions of re and ed).
      *> Input: FN-NAME, W-RE, W-ED (COMP-2). Output: W-OUT (COMP-2), ST (status), FOUND-FN.
           MOVE 'Y' TO FOUND-FN
           EVALUATE FUNCTION TRIM(FN-NAME)
           WHEN "colebrook"
               CALL STATIC "rm_friction_colebrook" USING BY VALUE W-RE W-ED
                    BY REFERENCE W-OUT RETURNING ST
           WHEN "clamond"
               CALL STATIC "rm_friction_clamond" USING BY VALUE W-RE W-ED
                    BY REFERENCE W-OUT RETURNING ST
           WHEN "moody"
               CALL STATIC "rm_friction_moody" USING BY VALUE W-RE W-ED
                    BY REFERENCE W-OUT RETURNING ST
           WHEN "alshul_1952"
               CALL STATIC "rm_friction_alshul_1952" USING BY VALUE W-RE W-ED
                    BY REFERENCE W-OUT RETURNING ST
           WHEN "wood_1966"
               CALL STATIC "rm_friction_wood_1966" USING BY VALUE W-RE W-ED
                    BY REFERENCE W-OUT RETURNING ST
           WHEN "churchill_1973"
               CALL STATIC "rm_friction_churchill_1973" USING BY VALUE W-RE W-ED
                    BY REFERENCE W-OUT RETURNING ST
           WHEN "eck_1973"
               CALL STATIC "rm_friction_eck_1973" USING BY VALUE W-RE W-ED
                    BY REFERENCE W-OUT RETURNING ST
           WHEN "jain_1976"
               CALL STATIC "rm_friction_jain_1976" USING BY VALUE W-RE W-ED
                    BY REFERENCE W-OUT RETURNING ST
           WHEN "swamee_jain_1976"
               CALL STATIC "rm_friction_swamee_jain_1976" USING BY VALUE W-RE W-ED
                    BY REFERENCE W-OUT RETURNING ST
           WHEN "churchill_1977"
               CALL STATIC "rm_friction_churchill_1977" USING BY VALUE W-RE W-ED
                    BY REFERENCE W-OUT RETURNING ST
           WHEN "chen_1979"
               CALL STATIC "rm_friction_chen_1979" USING BY VALUE W-RE W-ED
                    BY REFERENCE W-OUT RETURNING ST
           WHEN "round_1980"
               CALL STATIC "rm_friction_round_1980" USING BY VALUE W-RE W-ED
                    BY REFERENCE W-OUT RETURNING ST
           WHEN "shacham_1980"
               CALL STATIC "rm_friction_shacham_1980" USING BY VALUE W-RE W-ED
                    BY REFERENCE W-OUT RETURNING ST
           WHEN "barr_1981"
               CALL STATIC "rm_friction_barr_1981" USING BY VALUE W-RE W-ED
                    BY REFERENCE W-OUT RETURNING ST
           WHEN "zigrang_sylvester_1"
               CALL STATIC "rm_friction_zigrang_sylvester_1" USING BY VALUE W-RE W-ED
                    BY REFERENCE W-OUT RETURNING ST
           WHEN "zigrang_sylvester_2"
               CALL STATIC "rm_friction_zigrang_sylvester_2" USING BY VALUE W-RE W-ED
                    BY REFERENCE W-OUT RETURNING ST
           WHEN "haaland"
               CALL STATIC "rm_friction_haaland" USING BY VALUE W-RE W-ED
                    BY REFERENCE W-OUT RETURNING ST
           WHEN "serghides_1"
               CALL STATIC "rm_friction_serghides_1" USING BY VALUE W-RE W-ED
                    BY REFERENCE W-OUT RETURNING ST
           WHEN "serghides_2"
               CALL STATIC "rm_friction_serghides_2" USING BY VALUE W-RE W-ED
                    BY REFERENCE W-OUT RETURNING ST
           WHEN "tsal_1989"
               CALL STATIC "rm_friction_tsal_1989" USING BY VALUE W-RE W-ED
                    BY REFERENCE W-OUT RETURNING ST
           WHEN "manadilli_1997"
               CALL STATIC "rm_friction_manadilli_1997" USING BY VALUE W-RE W-ED
                    BY REFERENCE W-OUT RETURNING ST
           WHEN "romeo_2002"
               CALL STATIC "rm_friction_romeo_2002" USING BY VALUE W-RE W-ED
                    BY REFERENCE W-OUT RETURNING ST
           WHEN "sonnad_goudar_2006"
               CALL STATIC "rm_friction_sonnad_goudar_2006" USING BY VALUE W-RE W-ED
                    BY REFERENCE W-OUT RETURNING ST
           WHEN "rao_kumar_2007"
               CALL STATIC "rm_friction_rao_kumar_2007" USING BY VALUE W-RE W-ED
                    BY REFERENCE W-OUT RETURNING ST
           WHEN "buzzelli_2008"
               CALL STATIC "rm_friction_buzzelli_2008" USING BY VALUE W-RE W-ED
                    BY REFERENCE W-OUT RETURNING ST
           WHEN "avci_karagoz_2009"
               CALL STATIC "rm_friction_avci_karagoz_2009" USING BY VALUE W-RE W-ED
                    BY REFERENCE W-OUT RETURNING ST
           WHEN "papaevangelo_2010"
               CALL STATIC "rm_friction_papaevangelo_2010" USING BY VALUE W-RE W-ED
                    BY REFERENCE W-OUT RETURNING ST
           WHEN "brkic_2011_1"
               CALL STATIC "rm_friction_brkic_2011_1" USING BY VALUE W-RE W-ED
                    BY REFERENCE W-OUT RETURNING ST
           WHEN "brkic_2011_2"
               CALL STATIC "rm_friction_brkic_2011_2" USING BY VALUE W-RE W-ED
                    BY REFERENCE W-OUT RETURNING ST
           WHEN "fang_2011"
               CALL STATIC "rm_friction_fang_2011" USING BY VALUE W-RE W-ED
                    BY REFERENCE W-OUT RETURNING ST
           WHEN "laminar"
               CALL STATIC "rm_friction_laminar" USING BY VALUE W-RE
                    BY REFERENCE W-OUT RETURNING ST
           WHEN "blasius"
               CALL STATIC "rm_friction_blasius" USING BY VALUE W-RE
                    BY REFERENCE W-OUT RETURNING ST
           WHEN "prandtl_von_karman_nikuradse"
               CALL STATIC "rm_friction_prandtl_von_karman_nikuradse" USING BY VALUE W-RE
                    BY REFERENCE W-OUT RETURNING ST
           WHEN "von_karman"
               CALL STATIC "rm_friction_von_karman" USING BY VALUE W-ED
                    BY REFERENCE W-OUT RETURNING ST
           WHEN "friction_factor"
               CALL STATIC "rm_friction_friction_factor"
                    USING BY VALUE W-RE W-ED
                    BY REFERENCE W-OUT RETURNING ST
           WHEN "rectangular_laminar_product"
               CALL STATIC "rm_friction_rectangular_laminar_product" USING BY VALUE W-RE
                    BY REFERENCE W-OUT RETURNING ST
           WHEN "annular_laminar_product"
               CALL STATIC "rm_friction_annular_laminar_product" USING BY VALUE W-RE
                    BY REFERENCE W-OUT RETURNING ST
           WHEN "rectangular_hydraulic_diameter"
               CALL STATIC "rm_friction_rectangular_hydraulic_diameter" USING BY VALUE W-RE W-ED
                    BY REFERENCE W-OUT RETURNING ST
           WHEN "annular_hydraulic_diameter"
               CALL STATIC "rm_friction_annular_hydraulic_diameter" USING BY VALUE W-RE W-ED
                    BY REFERENCE W-OUT RETURNING ST
           WHEN OTHER
               MOVE 'N' TO FOUND-FN
           END-EVALUATE
