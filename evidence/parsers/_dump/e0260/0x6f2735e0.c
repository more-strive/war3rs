
void FUN_6f2735e0(int param_1)

{
  undefined4 *puVar1;
  uint uVar2;
  char *pcVar3;
  uint uVar4;
  undefined4 uVar5;
  int iVar6;
  int iVar7;
  int *piVar8;
  int iVar9;
  int in_ECX;
  int iVar10;
  uint uVar11;
  int iVar12;
  undefined4 *puVar13;
  uint uVar14;
  int *piVar15;
  undefined4 local_7c;
  int *local_78;
  int local_74;
  undefined4 local_70;
  undefined4 local_6c;
  uint local_68;
  int local_64;
  undefined4 local_60;
  uint local_5c;
  uint local_58;
  int local_54;
  uint local_50;
  uint local_4c;
  uint local_48;
  int local_44;
  uint local_40;
  uint local_3c;
  uint local_38;
  int local_34;
  uint local_30;
  uint local_2c;
  uint local_28;
  int *local_24;
  int *local_20;
  uint local_1c;
  int *local_18;
  int local_14;
  void *local_10;
  undefined1 *puStack_c;
  uint local_8;
  
  local_8 = 0xffffffff;
  puStack_c = &LAB_6f8cd377;
  local_10 = ExceptionList;
  ExceptionList = &local_10;
  pcVar3 = "mirror update only...";
  if (param_1 == 0) {
    pcVar3 = "...";
  }
  local_14 = in_ECX;
  FUN_6f273290(1,"Realizing %s for player %d",pcVar3,*(undefined4 *)(in_ECX + 0x1ac),
               DAT_6fb6a774 ^ (uint)&stack0xfffffffc);
  local_6c = 0;
  local_68 = 0;
  local_64 = 0;
  local_60 = 0;
  local_7c = 0;
  local_78 = (int *)0x0;
  local_74 = 0;
  local_70 = 0;
  uVar14 = 0;
  local_3c = 0;
  local_38 = 0;
  local_34 = 0;
  local_28 = 0;
  local_30 = 0;
  local_8._0_1_ = 2;
  local_8._1_3_ = 0;
  FUN_6f275ee0(&local_6c);
  FUN_6f275ed0(&local_7c);
  local_1c = local_68;
  local_20 = local_78;
  local_5c = 0;
  local_58 = 0;
  local_54 = 0;
  local_50 = 0;
  local_4c = 0;
  local_48 = 0;
  local_44 = 0;
  local_40 = 0;
  local_8 = CONCAT31(local_8._1_3_,4);
  FUN_6f271290();
  local_24 = (int *)0x0;
  iVar6 = DAT_6fbe40a8;
  if (local_20 != (int *)0x0) {
    do {
      piVar15 = *(int **)(local_74 + (int)local_24 * 4);
      if (piVar15 != (int *)0x0) {
        uVar11 = piVar15[3];
        if ((int)uVar11 < 0) {
          if ((uVar11 & 0x7fffffff) < *(uint *)(iVar6 + 0x3c)) {
            iVar9 = *(int *)(*(int *)(iVar6 + 0x2c) + uVar11 * 8);
            uVar4 = piVar15[3];
            goto joined_r0x6f273741;
          }
        }
        else if (uVar11 < *(uint *)(iVar6 + 0x1c)) {
          iVar9 = *(int *)(*(int *)(iVar6 + 0xc) + uVar11 * 8);
          uVar4 = uVar11;
joined_r0x6f273741:
          if (iVar9 == -2) {
            if ((int)uVar11 < 0) {
              iVar9 = *(int *)(*(int *)(iVar6 + 0x2c) + 4 + uVar4 * 8);
            }
            else {
              iVar9 = *(int *)(*(int *)(iVar6 + 0xc) + 4 + uVar4 * 8);
            }
            iVar10 = 0;
            if (*(int *)(iVar9 + 0x18) == piVar15[4]) {
              iVar10 = iVar9;
            }
            if (iVar10 != 0) {
              local_28 = 0;
              iVar9 = 0;
              if (*(int *)(iVar10 + 0xc) == 0x2b61676c) {
                iVar9 = iVar10;
              }
              if ((iVar9 != 0) && (*(int *)(iVar9 + 0x20) == 0)) {
                uVar11 = 0;
                if (local_1c != 0) {
                  do {
                    iVar6 = DAT_6fbe40a8;
                    if (*(int **)(local_64 + uVar11 * 4) == piVar15) break;
                    uVar11 = uVar11 + 1;
                  } while (uVar11 < local_1c);
                }
                if (uVar11 == local_1c) {
                  uVar5 = FUN_6f326ba0(piVar15[3],piVar15[4],*(undefined4 *)(local_14 + 0x1ac));
                  FUN_6f273290(0,"delta add %-20s %x:%x for player %d",uVar5);
                  uVar11 = local_58 + 1;
                  if (local_5c < uVar11) {
                    uVar4 = local_50;
                    if (local_50 == 0) {
                      if (uVar11 < 0x40) {
                        uVar4 = uVar11;
                        for (uVar2 = local_58 & uVar11; uVar2 != 0; uVar2 = uVar2 - 1 & uVar2) {
                          uVar4 = uVar2;
                        }
                        if (uVar4 == 0) {
                          uVar4 = 1;
                        }
                      }
                      else {
                        local_50 = 0x40;
                        uVar4 = 0x40;
                      }
                    }
                    if (uVar11 % uVar4 != 0) {
                      uVar11 = uVar11 + (uVar4 - uVar11 % uVar4);
                    }
                    FUN_6f1c8d30(uVar11);
                  }
                  local_18 = (int *)(local_54 + local_58 * 4);
                  local_58 = local_58 + 1;
                  if (local_18 == (int *)0x0) {
                    local_18 = (int *)0x0;
                  }
                  else {
                    *local_18 = 0;
                  }
                  local_8 = CONCAT31(local_8._1_3_,4);
                  FUN_6f667470();
                  (**(code **)(*piVar15 + 0x1c))();
                  iVar6 = FUN_6f02fbf0();
                  puVar13 = (undefined4 *)(-(uint)(iVar6 != 0) & (uint)piVar15);
                  puVar1 = (undefined4 *)*local_18;
                  if (puVar1 != puVar13) {
                    if (puVar1 != (undefined4 *)0x0) {
                      piVar8 = puVar1 + 1;
                      *piVar8 = *piVar8 + -1;
                      if (*piVar8 == 0) {
                        (**(code **)*puVar1)();
                      }
                    }
                    if (puVar13 != (undefined4 *)0x0) {
                      piVar15[1] = piVar15[1] + 1;
                    }
                    *local_18 = (int)puVar13;
                  }
                  uVar11 = local_38 + 1;
                  if (local_3c < uVar11) {
                    if (uVar14 == 0) {
                      if (uVar11 < 0x40) {
                        uVar14 = uVar11;
                        for (uVar4 = local_38 & uVar11; uVar4 != 0; uVar4 = uVar4 - 1 & uVar4) {
                          uVar14 = uVar4;
                        }
                        if (uVar14 == 0) {
                          uVar14 = 1;
                        }
                      }
                      else {
                        local_30 = 0x40;
                        uVar14 = 0x40;
                      }
                    }
                    if (uVar11 % uVar14 != 0) {
                      uVar11 = uVar11 + (uVar14 - uVar11 % uVar14);
                    }
                    FUN_6f1c8d30(uVar11);
                    uVar14 = local_30;
                  }
                  local_18 = (int *)(local_34 + local_38 * 4);
                  local_38 = local_38 + 1;
                  if (local_18 == (int *)0x0) {
                    local_18 = (int *)0x0;
                  }
                  else {
                    *local_18 = 0;
                  }
                  local_8 = CONCAT31(local_8._1_3_,4);
                  FUN_6f667470();
                  (**(code **)(*piVar15 + 0x1c))();
                  iVar6 = FUN_6f02fbf0();
                  puVar13 = (undefined4 *)(-(uint)(iVar6 != 0) & (uint)piVar15);
                  puVar1 = (undefined4 *)*local_18;
                  iVar6 = DAT_6fbe40a8;
                  if (puVar1 != puVar13) {
                    if (puVar1 != (undefined4 *)0x0) {
                      piVar8 = puVar1 + 1;
                      *piVar8 = *piVar8 + -1;
                      if (*piVar8 == 0) {
                        (**(code **)*puVar1)();
                      }
                    }
                    if (puVar13 != (undefined4 *)0x0) {
                      piVar15[1] = piVar15[1] + 1;
                    }
                    *local_18 = (int)puVar13;
                    iVar6 = DAT_6fbe40a8;
                  }
                }
              }
            }
          }
        }
      }
      local_24 = (int *)((int)local_24 + 1);
      local_28 = uVar14;
    } while (local_24 < local_20);
  }
  local_24 = (int *)0x0;
  if (local_1c != 0) {
    do {
      piVar15 = *(int **)(local_64 + (int)local_24 * 4);
      if (piVar15 != (int *)0x0) {
        uVar14 = piVar15[3];
        if ((int)uVar14 < 0) {
          local_18 = (int *)(uVar14 & 0x7fffffff);
          if (local_18 < *(int **)(iVar6 + 0x3c)) {
            iVar9 = *(int *)(*(int *)(iVar6 + 0x2c) + uVar14 * 8);
            goto joined_r0x6f2739ee;
          }
        }
        else if (uVar14 < *(uint *)(iVar6 + 0x1c)) {
          iVar9 = *(int *)(*(int *)(iVar6 + 0xc) + uVar14 * 8);
joined_r0x6f2739ee:
          if (iVar9 == -2) {
            if ((int)uVar14 < 0) {
              iVar9 = *(int *)(*(int *)(iVar6 + 0x2c) + 4 + uVar14 * 8);
            }
            else {
              iVar9 = *(int *)(*(int *)(iVar6 + 0xc) + 4 + uVar14 * 8);
            }
            iVar10 = 0;
            if (*(int *)(iVar9 + 0x18) == piVar15[4]) {
              iVar10 = iVar9;
            }
            if (iVar10 != 0) {
              iVar9 = 0;
              if (*(int *)(iVar10 + 0xc) == 0x2b61676c) {
                iVar9 = iVar10;
              }
              if ((iVar9 != 0) && (*(int *)(iVar9 + 0x20) == 0)) {
                piVar8 = (int *)0x0;
                if (local_20 != (int *)0x0) {
                  do {
                    if (*(int **)(local_74 + (int)piVar8 * 4) == piVar15) break;
                    piVar8 = (int *)((int)piVar8 + 1);
                  } while (piVar8 < local_20);
                }
                if (piVar8 == local_20) {
                  uVar5 = FUN_6f326ba0(uVar14,piVar15[4],*(undefined4 *)(local_14 + 0x1ac));
                  FUN_6f273290(0,"delta rem %-20s %x:%x for player %d",uVar5);
                  uVar14 = local_48 + 1;
                  if (local_4c < uVar14) {
                    uVar11 = local_40;
                    if (local_40 == 0) {
                      if (uVar14 < 0x40) {
                        uVar11 = uVar14;
                        for (uVar4 = local_48 & uVar14; uVar4 != 0; uVar4 = uVar4 - 1 & uVar4) {
                          uVar11 = uVar4;
                        }
                        if (uVar11 == 0) {
                          uVar11 = 1;
                        }
                      }
                      else {
                        local_40 = 0x40;
                        uVar11 = 0x40;
                      }
                    }
                    if (uVar14 % uVar11 != 0) {
                      uVar14 = uVar14 + (uVar11 - uVar14 % uVar11);
                    }
                    FUN_6f1c8d30(uVar14);
                  }
                  local_18 = (int *)(local_44 + local_48 * 4);
                  local_48 = local_48 + 1;
                  if (local_18 == (int *)0x0) {
                    local_18 = (int *)0x0;
                  }
                  else {
                    *local_18 = 0;
                  }
                  local_8 = CONCAT31(local_8._1_3_,4);
                  FUN_6f667470();
                  (**(code **)(*piVar15 + 0x1c))();
                  iVar6 = FUN_6f02fbf0();
                  puVar13 = (undefined4 *)(-(uint)(iVar6 != 0) & (uint)piVar15);
                  puVar1 = (undefined4 *)*local_18;
                  iVar6 = DAT_6fbe40a8;
                  if (puVar1 != puVar13) {
                    if (puVar1 != (undefined4 *)0x0) {
                      piVar8 = puVar1 + 1;
                      *piVar8 = *piVar8 + -1;
                      if (*piVar8 == 0) {
                        (**(code **)*puVar1)();
                      }
                    }
                    if (puVar13 != (undefined4 *)0x0) {
                      piVar15[1] = piVar15[1] + 1;
                    }
                    *local_18 = (int)puVar13;
                    iVar6 = DAT_6fbe40a8;
                  }
                }
              }
            }
          }
        }
      }
      local_24 = (int *)((int)local_24 + 1);
      uVar14 = local_28;
    } while (local_24 < local_1c);
  }
  local_24 = (int *)local_48;
  local_2c = local_58;
  local_18 = (int *)local_38;
  local_28 = 0;
  iVar6 = local_44;
  uVar11 = local_38;
  piVar15 = (int *)local_48;
  if (local_1c != 0) {
    do {
      piVar8 = *(int **)(local_64 + local_28 * 4);
      uVar4 = 0;
      if (piVar15 != (int *)0x0) {
        do {
          if (*(int **)(iVar6 + uVar4 * 4) == piVar8) break;
          uVar4 = uVar4 + 1;
        } while (uVar4 < piVar15);
      }
      if ((int *)uVar4 == piVar15) {
        uVar4 = 0;
        if (uVar11 != 0) {
          do {
            iVar6 = local_44;
            piVar15 = local_24;
            if (*(int **)(local_34 + uVar4 * 4) == piVar8) break;
            uVar4 = uVar4 + 1;
          } while (uVar4 < uVar11);
        }
        if (uVar4 == uVar11) {
          uVar5 = FUN_6f326ba0(piVar8[3],piVar8[4],*(undefined4 *)(local_14 + 0x1ac));
          FUN_6f273290(0,"delta keep %-20s %x:%x for player %d",uVar5);
          uVar11 = local_38 + 1;
          if (local_3c < uVar11) {
            if (uVar14 == 0) {
              if (uVar11 < 0x40) {
                uVar14 = uVar11;
                for (uVar4 = local_38 & uVar11; uVar4 != 0; uVar4 = uVar4 - 1 & uVar4) {
                  uVar14 = uVar4;
                }
                if (uVar14 == 0) {
                  uVar14 = 1;
                }
              }
              else {
                local_30 = 0x40;
                uVar14 = 0x40;
              }
            }
            if (uVar11 % uVar14 != 0) {
              uVar11 = uVar11 + (uVar14 - uVar11 % uVar14);
            }
            FUN_6f1c8d30(uVar11);
            uVar14 = local_30;
          }
          local_20 = (int *)(local_34 + local_38 * 4);
          local_38 = local_38 + 1;
          if (local_20 == (int *)0x0) {
            local_20 = (int *)0x0;
          }
          else {
            *local_20 = 0;
          }
          local_8 = CONCAT31(local_8._1_3_,4);
          FUN_6f667470();
          (**(code **)(*piVar8 + 0x1c))();
          iVar6 = FUN_6f02fbf0();
          puVar13 = (undefined4 *)(-(uint)(iVar6 != 0) & (uint)piVar8);
          puVar1 = (undefined4 *)*local_20;
          if (puVar1 != puVar13) {
            if (puVar1 != (undefined4 *)0x0) {
              piVar15 = puVar1 + 1;
              *piVar15 = *piVar15 + -1;
              if (*piVar15 == 0) {
                (**(code **)*puVar1)();
              }
            }
            if (puVar13 != (undefined4 *)0x0) {
              piVar8[1] = piVar8[1] + 1;
            }
            *local_20 = (int)puVar13;
          }
          uVar11 = (int)local_18 + 1;
          iVar6 = local_44;
          piVar15 = local_24;
          local_18 = (int *)uVar11;
        }
      }
      local_28 = local_28 + 1;
    } while (local_28 < local_1c);
  }
  piVar15 = (int *)(local_14 + 0x1c4);
  local_20 = piVar15;
  (**(code **)(*piVar15 + 0xc))();
  local_28 = 0;
  piVar8 = local_18;
  iVar6 = local_34;
  iVar9 = DAT_6fbe40a8;
  if (local_18 != (int *)0x0) {
    do {
      iVar10 = *(int *)(iVar6 + local_28 * 4);
      if (iVar10 != 0) {
        uVar14 = *(uint *)(iVar10 + 0xc);
        iVar6 = local_34;
        if ((int)uVar14 < 0) {
          if ((uVar14 & 0x7fffffff) < *(uint *)(iVar9 + 0x3c)) {
            iVar7 = *(int *)(*(int *)(iVar9 + 0x2c) + uVar14 * 8);
            piVar15 = local_20;
            goto joined_r0x6f273d4b;
          }
        }
        else if (uVar14 < *(uint *)(iVar9 + 0x1c)) {
          iVar7 = *(int *)(*(int *)(iVar9 + 0xc) + uVar14 * 8);
joined_r0x6f273d4b:
          piVar8 = local_18;
          if (iVar7 == -2) {
            if ((int)uVar14 < 0) {
              iVar7 = *(int *)(iVar9 + 0x2c);
              uVar14 = uVar14 & 0x7fffffff;
            }
            else {
              iVar7 = *(int *)(iVar9 + 0xc);
            }
            iVar7 = *(int *)(iVar7 + 4 + uVar14 * 8);
            iVar12 = 0;
            if (*(int *)(iVar7 + 0x18) == *(int *)(iVar10 + 0x10)) {
              iVar12 = iVar7;
            }
            if (iVar12 != 0) {
              iVar7 = 0;
              if (*(int *)(iVar12 + 0xc) == 0x2b61676c) {
                iVar7 = iVar12;
              }
              if ((iVar7 != 0) && (*(int *)(iVar7 + 0x20) == 0)) {
                (**(code **)(*piVar15 + 4))(iVar10,0,1);
                piVar8 = local_18;
                iVar6 = local_34;
                iVar9 = DAT_6fbe40a8;
              }
            }
          }
        }
      }
      local_28 = local_28 + 1;
      piVar15 = local_20;
    } while (local_28 < piVar8);
  }
  if (param_1 == 0) {
    if (local_24 != (int *)0x0) {
      FUN_6f69f7b0();
    }
    if (local_2c != 0) {
      FUN_6f69f7b0();
    }
  }
  piVar15 = *(int **)(local_14 + 0x1d8);
  piVar8 = (int *)FUN_6f2725e0();
  if (piVar8 == (int *)0x0) {
    iVar9 = -1;
    pcVar3 = "<none>";
    iVar6 = -1;
  }
  else {
    iVar6 = piVar8[3];
    iVar9 = piVar8[4];
    pcVar3 = (char *)FUN_6f326ba0();
  }
  FUN_6f273290(0,"Local sel subgroup %-20s %x:%x for player %d",pcVar3,iVar6,iVar9,
               *(undefined4 *)(local_14 + 0x1ac));
  if (piVar15 == (int *)0x0) {
    iVar9 = -1;
    pcVar3 = "<none>";
    iVar6 = -1;
  }
  else {
    iVar6 = piVar15[3];
    iVar9 = piVar15[4];
    pcVar3 = (char *)FUN_6f326ba0();
  }
  FUN_6f273290(0,"Sync sel subgroup %-20s %x:%x for player %d",pcVar3,iVar6,iVar9,
               *(undefined4 *)(local_14 + 0x1ac));
  if (piVar8 == (int *)0x0) goto LAB_6f274011;
  uVar14 = piVar8[3];
  if ((int)uVar14 < 0) {
    if (*(uint *)(DAT_6fbe40a8 + 0x3c) <= (uVar14 & 0x7fffffff)) goto LAB_6f274011;
    iVar6 = *(int *)(*(int *)(DAT_6fbe40a8 + 0x2c) + uVar14 * 8);
  }
  else {
    if (*(uint *)(DAT_6fbe40a8 + 0x1c) <= uVar14) goto LAB_6f274011;
    iVar6 = *(int *)(*(int *)(DAT_6fbe40a8 + 0xc) + uVar14 * 8);
  }
  if (iVar6 != -2) goto LAB_6f274011;
  if ((int)uVar14 < 0) {
    iVar6 = *(int *)(DAT_6fbe40a8 + 0x2c);
    uVar14 = uVar14 & 0x7fffffff;
  }
  else {
    iVar6 = *(int *)(DAT_6fbe40a8 + 0xc);
  }
  iVar6 = *(int *)(iVar6 + 4 + uVar14 * 8);
  iVar9 = 0;
  if (*(int *)(iVar6 + 0x18) == piVar8[4]) {
    iVar9 = iVar6;
  }
  if (iVar9 == 0) goto LAB_6f274011;
  iVar6 = 0;
  if (*(int *)(iVar9 + 0xc) == 0x2b61676c) {
    iVar6 = iVar9;
  }
  if ((iVar6 == 0) || (*(int *)(iVar6 + 0x20) != 0)) goto LAB_6f274011;
  if (piVar15 != (int *)0x0) {
    uVar14 = piVar15[3];
    if ((int)uVar14 < 0) {
      if ((uVar14 & 0x7fffffff) < *(uint *)(DAT_6fbe40a8 + 0x3c)) {
        iVar6 = *(int *)(*(int *)(DAT_6fbe40a8 + 0x2c) + uVar14 * 8);
        goto joined_r0x6f273f67;
      }
    }
    else if (uVar14 < *(uint *)(DAT_6fbe40a8 + 0x1c)) {
      iVar6 = *(int *)(*(int *)(DAT_6fbe40a8 + 0xc) + uVar14 * 8);
joined_r0x6f273f67:
      if (iVar6 == -2) {
        if ((int)uVar14 < 0) {
          iVar6 = *(int *)(DAT_6fbe40a8 + 0x2c);
          uVar14 = uVar14 & 0x7fffffff;
        }
        else {
          iVar6 = *(int *)(DAT_6fbe40a8 + 0xc);
        }
        iVar6 = *(int *)(iVar6 + 4 + uVar14 * 8);
        iVar9 = 0;
        if (*(int *)(iVar6 + 0x18) == piVar15[4]) {
          iVar9 = iVar6;
        }
        if (iVar9 != 0) {
          iVar6 = 0;
          if (*(int *)(iVar9 + 0xc) == 0x2b61676c) {
            iVar6 = iVar9;
          }
          if (((iVar6 != 0) && (*(int *)(iVar6 + 0x20) == 0)) && (piVar15 == piVar8))
          goto LAB_6f274011;
        }
      }
    }
  }
  FUN_6f69fbd0();
  FUN_6f69fb40();
  FUN_6f667470();
  (**(code **)(*piVar8 + 0x1c))();
  iVar6 = FUN_6f02fbf0();
  puVar13 = (undefined4 *)(-(uint)(iVar6 != 0) & (uint)piVar8);
  puVar1 = *(undefined4 **)(local_14 + 0x1d8);
  if (puVar1 != puVar13) {
    if (puVar1 != (undefined4 *)0x0) {
      piVar15 = puVar1 + 1;
      *piVar15 = *piVar15 + -1;
      if (*piVar15 == 0) {
        (**(code **)*puVar1)();
      }
    }
    if (puVar13 != (undefined4 *)0x0) {
      piVar8[1] = piVar8[1] + 1;
    }
    *(undefined4 **)(local_14 + 0x1d8) = puVar13;
  }
  *(int *)(local_14 + 0x1dc) = piVar8[0xc];
LAB_6f274011:
  iVar6 = FUN_6f2724b0();
  iVar9 = FUN_6f2724c0();
  if ((iVar9 != 0) && (iVar9 != iVar6)) {
    FUN_6f69f950();
  }
  uVar14 = 0;
  local_8 = CONCAT31(local_8._1_3_,3);
  if (local_48 != 0) {
    do {
      puVar1 = *(undefined4 **)(local_44 + uVar14 * 4);
      if (puVar1 != (undefined4 *)0x0) {
        piVar15 = puVar1 + 1;
        *piVar15 = *piVar15 + -1;
        if (*piVar15 == 0) {
          (**(code **)*puVar1)();
        }
      }
      uVar14 = uVar14 + 1;
    } while (uVar14 < local_48);
  }
  if (local_44 != 0) {
    Ordinal_403(local_44,s___AV__CAgentPtr_VCUnit_____6fb82838,0xfffffffe,0);
  }
  uVar14 = 0;
  local_8 = CONCAT31(local_8._1_3_,2);
  if (local_58 != 0) {
    do {
      puVar1 = *(undefined4 **)(local_54 + uVar14 * 4);
      if (puVar1 != (undefined4 *)0x0) {
        piVar15 = puVar1 + 1;
        *piVar15 = *piVar15 + -1;
        if (*piVar15 == 0) {
          (**(code **)*puVar1)();
        }
      }
      uVar14 = uVar14 + 1;
    } while (uVar14 < local_58);
  }
  if (local_54 != 0) {
    Ordinal_403(local_54,s___AV__CAgentPtr_VCUnit_____6fb82838,0xfffffffe,0);
  }
  uVar14 = local_38;
  uVar11 = 0;
  local_8 = CONCAT31(local_8._1_3_,1);
  iVar6 = local_34;
  if (local_38 != 0) {
    do {
      puVar1 = *(undefined4 **)(iVar6 + uVar11 * 4);
      if (puVar1 != (undefined4 *)0x0) {
        piVar15 = puVar1 + 1;
        *piVar15 = *piVar15 + -1;
        if (*piVar15 == 0) {
          (**(code **)*puVar1)();
          iVar6 = local_34;
        }
      }
      uVar11 = uVar11 + 1;
    } while (uVar11 < uVar14);
  }
  if (local_34 != 0) {
    Ordinal_403(local_34,s___AV__CAgentPtr_VCUnit_____6fb82838,0xfffffffe,0);
  }
  piVar15 = (int *)0x0;
  local_8 = local_8 & 0xffffff00;
  if (local_78 != (int *)0x0) {
    do {
      puVar1 = *(undefined4 **)(local_74 + (int)piVar15 * 4);
      if (puVar1 != (undefined4 *)0x0) {
        piVar8 = puVar1 + 1;
        *piVar8 = *piVar8 + -1;
        if (*piVar8 == 0) {
          (**(code **)*puVar1)();
        }
      }
      piVar15 = (int *)((int)piVar15 + 1);
    } while (piVar15 < local_78);
  }
  if (local_74 != 0) {
    Ordinal_403(local_74,s___AV__CAgentPtr_VCUnit_____6fb82838,0xfffffffe,0);
  }
  uVar14 = 0;
  local_8 = 0xffffffff;
  if (local_68 != 0) {
    do {
      puVar1 = *(undefined4 **)(local_64 + uVar14 * 4);
      if (puVar1 != (undefined4 *)0x0) {
        piVar15 = puVar1 + 1;
        *piVar15 = *piVar15 + -1;
        if (*piVar15 == 0) {
          (**(code **)*puVar1)();
        }
      }
      uVar14 = uVar14 + 1;
    } while (uVar14 < local_68);
  }
  if (local_64 != 0) {
    Ordinal_403(local_64,s___AV__CAgentPtr_VCUnit_____6fb82838,0xfffffffe,0);
  }
  ExceptionList = local_10;
  return;
}

